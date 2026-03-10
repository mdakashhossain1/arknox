<!-- Profile Picture Upload with Face Detection -->

<!-- Page Heading -->
<div class="d-flex justify-content-between align-items-center mb-4">
    <h1 class="h3 mb-0">Profile Picture Update</h1>
    <a href="<?php echo base_url('users/general_setting'); ?>" class="btn btn-secondary btn-sm">
        <i class="fas fa-arrow-left me-1"></i>Back
    </a>
</div>

<!-- Current Profile Picture -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 fw-bold text-primary">Current Profile Picture</h6>
    </div>
    <div class="card-body text-center">
        <?php if (!empty($user['profile_picture'])): ?>
            <img src="<?php echo base_url('uploads/profile_pictures/' . $user['profile_picture']); ?>"
                 alt="Profile Picture"
                 style="width: 200px; height: 200px; border-radius: 50%; object-fit: cover; border: 4px solid #dee2e6;">
        <?php else: ?>
            <div style="width: 200px; height: 200px; border-radius: 50%; background: #f8f9fa; display: inline-flex; align-items: center; justify-content: center; font-size: 80px; color: #dee2e6; border: 4px solid #dee2e6;">
                <i class="fas fa-user"></i>
            </div>
        <?php endif; ?>
        <div class="mt-3">
            <h5><?php echo $user['first_name'] . ' ' . $user['last_name']; ?></h5>
            <p class="text-muted"><?php echo $user['email']; ?></p>
        </div>
    </div>
</div>

<!-- Upload New Picture -->
<div class="card shadow mb-4">
    <div class="card-header py-3">
        <h6 class="m-0 fw-bold text-primary">Upload New Picture</h6>
    </div>
    <div class="card-body">
        <div class="alert alert-info">
            <i class="fas fa-info-circle me-2"></i>
            <strong>Face Detection Enabled:</strong> Your image must contain exactly one clearly visible human face. Large images will be automatically compressed to under 100KB.
        </div>

        <form id="uploadForm" enctype="multipart/form-data">
            <div class="mb-3">
                <label class="form-label">Select Image</label>
                <input type="file" class="form-control" id="profilePicture" name="profile_picture" accept="image/jpeg,image/jpg,image/png" required>
                <div class="form-text">Supported: JPG, PNG. Images will be automatically compressed. Must contain a face.</div>
            </div>

            <!-- Loading State -->
            <div id="loadingState" class="text-center mb-3" style="display: none;">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
                <p class="mt-2 text-muted">Detecting face...</p>
            </div>

            <!-- Preview with Canvas -->
            <div id="preview" class="mb-3 text-center" style="display: none;">
                <div style="position: relative; display: inline-block;">
                    <canvas id="previewCanvas" style="max-width: 100%; border-radius: 10px; border: 2px solid #dee2e6;"></canvas>
                </div>
                <div id="faceDetectionResult" class="mt-2"></div>
            </div>

            <button type="submit" id="uploadBtn" class="btn btn-primary" disabled>
                <i class="fas fa-upload me-2"></i>Upload Picture
            </button>
        </form>
    </div>
</div>

<!-- Load face-api.js from CDN -->
<script src="https://cdn.jsdelivr.net/npm/face-api.js@0.22.2/dist/face-api.min.js"></script>

<?php start_js(); ?>
<script>
let modelsLoaded = false;
let detectedFace = false;

$(document).ready(async function() {
    // Load face detection models
    try {
        await loadModels();
        modelsLoaded = true;
        console.log('Face detection models loaded successfully');
    } catch (error) {
        console.error('Failed to load face detection models:', error);
        showError('Error', 'Failed to load face detection. Please refresh the page.');
    }

    // Handle file selection
    $('#profilePicture').change(async function(e) {
        if (!this.files || !this.files[0]) return;

        const file = this.files[0];

        // Validate file type
        if (!['image/jpeg', 'image/jpg', 'image/png'].includes(file.type)) {
            showError('Invalid Format', 'Only JPG and PNG images are allowed');
            $(this).val('');
            resetPreview();
            return;
        }

        // Show loading state
        $('#loadingState').show();
        $('#loadingState p').text('Processing image...');
        $('#preview').hide();
        $('#uploadBtn').prop('disabled', true);
        detectedFace = false;

        // Load and compress image
        const reader = new FileReader();
        reader.onload = async function(e) {
            const img = new Image();
            img.onload = async function() {
                // Compress image if needed
                const compressedFile = await compressImage(img, file.name, file.type);

                // Store compressed file for upload
                window.compressedImageFile = compressedFile;

                // Store compression info for display
                window.compressionInfo = {
                    original: (file.size / 1024).toFixed(2),
                    compressed: (compressedFile.size / 1024).toFixed(2),
                    wasCompressed: file.size > 100 * 1024
                };

                // Update loading message
                $('#loadingState p').text('Detecting face...');

                // Detect face in compressed image
                await detectFaceInImage(img);
                $('#loadingState').hide();
            };
            img.onerror = function() {
                $('#loadingState').hide();
                showError('Error', 'Failed to load image');
                resetPreview();
            };
            img.src = e.target.result;
        };
        reader.readAsDataURL(file);
    });

    // Handle form submission
    $('#uploadForm').submit(function(e) {
        e.preventDefault();

        if (!detectedFace) {
            showError('No Face Detected', 'Please select an image with exactly one visible face');
            return;
        }

        // Use compressed file if available, otherwise use original
        const fileToUpload = window.compressedImageFile || $('#profilePicture')[0].files[0];

        if (!fileToUpload) {
            showError('No File', 'Please select an image');
            return;
        }

        const formData = new FormData();
        formData.append('profile_picture', fileToUpload);

        showLoading('Uploading...');

        $.ajax({
            url: base_url + 'users/update_profile_picture',
            type: 'POST',
            data: formData,
            processData: false,
            contentType: false,
            success: function(response) {
                closeAlert();

                try {
                    const result = typeof response === 'string' ? JSON.parse(response) : response;

                    if (result.success) {
                        showSuccess('Success!', result.message || 'Profile picture updated');
                        setTimeout(() => location.reload(), 1500);
                    } else {
                        showError('Error', result.message || 'Upload failed');
                    }
                } catch(err) {
                    showError('Error', 'Invalid response from server');
                }
            },
            error: function(xhr) {
                closeAlert();
                showError('Error', 'Server error. Please try again.');
            }
        });
    });
});

// Compress image to under 100KB
async function compressImage(img, fileName, fileType) {
    const targetSizeKB = 100;
    const targetSize = targetSizeKB * 1024;

    // Create canvas
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d');

    // Set initial dimensions (max 1200px)
    let width = img.width;
    let height = img.height;
    const maxDimension = 1200;

    if (width > maxDimension || height > maxDimension) {
        if (width > height) {
            height = (height / width) * maxDimension;
            width = maxDimension;
        } else {
            width = (width / height) * maxDimension;
            height = maxDimension;
        }
    }

    canvas.width = width;
    canvas.height = height;
    ctx.drawImage(img, 0, 0, width, height);

    // Convert file type to JPEG for better compression
    const mimeType = 'image/jpeg';
    let quality = 0.9;
    let blob = null;

    // Try different quality levels until under target size
    while (quality > 0.1) {
        blob = await new Promise(resolve => {
            canvas.toBlob(resolve, mimeType, quality);
        });

        if (blob.size <= targetSize) {
            break;
        }

        // Reduce quality
        quality -= 0.1;
    }

    // If still too large, reduce dimensions
    if (blob.size > targetSize) {
        width = width * 0.8;
        height = height * 0.8;
        canvas.width = width;
        canvas.height = height;
        ctx.drawImage(img, 0, 0, width, height);

        blob = await new Promise(resolve => {
            canvas.toBlob(resolve, mimeType, 0.7);
        });
    }

    // Create file from blob
    const compressedFileName = fileName.replace(/\.[^/.]+$/, '.jpg');
    return new File([blob], compressedFileName, {
        type: mimeType,
        lastModified: Date.now()
    });
}

// Load face-api.js models from CDN
async function loadModels() {
    const MODEL_URL = 'https://cdn.jsdelivr.net/npm/@vladmandic/face-api/model/';

    await faceapi.nets.tinyFaceDetector.loadFromUri(MODEL_URL);
    await faceapi.nets.faceLandmark68Net.loadFromUri(MODEL_URL);
}

// Detect face in uploaded image
async function detectFaceInImage(img) {
    if (!modelsLoaded) {
        showError('Error', 'Face detection not ready. Please try again.');
        resetPreview();
        return;
    }

    try {
        // Detect faces
        const detections = await faceapi.detectAllFaces(img, new faceapi.TinyFaceDetectorOptions())
            .withFaceLandmarks();

        // Draw on canvas
        const canvas = document.getElementById('previewCanvas');
        const displaySize = { width: img.width, height: img.height };

        // Set canvas size to match image
        const maxWidth = 500;
        let width = img.width;
        let height = img.height;

        if (width > maxWidth) {
            const ratio = maxWidth / width;
            width = maxWidth;
            height = height * ratio;
        }

        canvas.width = width;
        canvas.height = height;

        // Draw image on canvas
        const ctx = canvas.getContext('2d');
        ctx.drawImage(img, 0, 0, width, height);

        // Resize detection results to match canvas
        const resizedDetections = faceapi.resizeResults(detections, { width, height });

        // Draw face detection boxes
        faceapi.draw.drawDetections(canvas, resizedDetections);
        faceapi.draw.drawFaceLandmarks(canvas, resizedDetections);

        // Show preview
        $('#preview').show();

        // Validate face count
        const faceCount = detections.length;
        const resultDiv = $('#faceDetectionResult');

        if (faceCount === 0) {
            resultDiv.html('<div class="alert alert-danger"><i class="fas fa-times-circle me-2"></i><strong>No face detected!</strong> Please select an image with a clearly visible human face.</div>');
            $('#uploadBtn').prop('disabled', true);
            detectedFace = false;
        } else if (faceCount === 1) {
            const confidence = (detections[0].detection.score * 100).toFixed(1);
            let message = `<div class="alert alert-success"><i class="fas fa-check-circle me-2"></i><strong>Face detected successfully!</strong> Confidence: ${confidence}%`;

            // Add compression info if available
            if (window.compressionInfo && window.compressionInfo.wasCompressed) {
                const savings = ((1 - window.compressionInfo.compressed / window.compressionInfo.original) * 100).toFixed(0);
                message += `<br><small><i class="fas fa-compress me-1"></i>Image compressed: ${window.compressionInfo.original}KB → ${window.compressionInfo.compressed}KB (${savings}% reduction)</small>`;
            } else if (window.compressionInfo) {
                message += `<br><small><i class="fas fa-check me-1"></i>File size: ${window.compressionInfo.compressed}KB (no compression needed)</small>`;
            }

            message += `</div>`;
            resultDiv.html(message);
            $('#uploadBtn').prop('disabled', false);
            detectedFace = true;
        } else {
            resultDiv.html(`<div class="alert alert-warning"><i class="fas fa-exclamation-triangle me-2"></i><strong>Multiple faces detected (${faceCount})!</strong> Please select an image with only one person.</div>`);
            $('#uploadBtn').prop('disabled', true);
            detectedFace = false;
        }

    } catch (error) {
        console.error('Face detection error:', error);
        showError('Detection Error', 'Failed to detect face. Please try another image.');
        resetPreview();
    }
}

// Reset preview state
function resetPreview() {
    $('#preview').hide();
    $('#uploadBtn').prop('disabled', true);
    $('#profilePicture').val('');
    detectedFace = false;
    window.compressedImageFile = null;
    window.compressionInfo = null;
}
</script>
<?php end_js(); ?>
