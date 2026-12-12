<?php
defined('BASEPATH') or exit('No direct script access allowed');
?>
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no">
    <meta name="description" content="Admin Management Page">
    <meta name="author" content="">

    <title>Admin Management</title>
    <?php $this->load->view('admin/adminheadertop') ?>

    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/sweetalert2@11/dist/sweetalert2.min.css">
    <link href="<?php echo base_url(); ?>assets/admin/vendor/fontawesome-free/css/all.min.css" rel="stylesheet">
    <link href="<?php echo base_url(); ?>assets/admin/css/sb-admin-2.min.css" rel="stylesheet">
</head>

<body id="page-top">

    <div id="wrapper">
        <?php $this->load->view('admin/sidebar'); ?>

        <div id="content-wrapper" class="d-flex flex-column">
            <div id="content">
                <?php $this->load->view('admin/topnav'); ?>

                <div class="container-fluid">
                    <h1 class="h3 mb-2 text-gray-800">Employee Management</h1>
                    <p class="mb-4">Manage employee records, including adding, removing, or updating information.</p>

                    <!-- Add Employee Form -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Add New Employee</h6>
                        </div>
                        <div class="card-body">
                            <form id="addEmployeeForm">
                                <div class="form-group">
                                    <label for="email">Email</label>
                                    <input type="email" class="form-control" id="email" name="email" required>
                                </div>
                                <div class="form-group">
                                    <label for="name">Name</label>
                                    <input type="text" class="form-control" id="name" name="name" required>
                                </div>
                                <div class="form-group">
                                    <label for="name">Phone Number</label>
                                    <input type="number" class="form-control" id="phone" name="phone" required>
                                </div>

                                <div class="form-group">
                                    <label for="emp_number">Employee ID</label>
                                    <div class="input-group">
                                        <input type="text" class="form-control" id="emp_number" name="emp_number">
                                        <div class="input-group-append">
                                            <button type="button" class="btn btn-primary"
                                                id="generateEmpId">Generate</button>
                                        </div>
                                    </div>
                                </div>

                                <div class="form-group">
                                    <label for="blood_group">Blood Group</label>
                                    <select class="form-control" id="blood_group" name="blood_group" required>
                                        <option value="">Select Blood Group</option>
                                        <option value="A+">A+</option>
                                        <option value="A-">A-</option>
                                        <option value="B+">B+</option>
                                        <option value="B-">B-</option>
                                        <option value="O+">O+</option>
                                        <option value="O-">O-</option>
                                        <option value="AB+">AB+</option>
                                        <option value="AB-">AB-</option>
                                    </select>
                                </div>

                                <div class="form-group">
                                    <label for="religion">Religion</label>
                                    <select class="form-control" id="religion" name="religion" required>
                                        <option value="">Select Religion</option>
                                        <option value="Hindu">Hindu</option>
                                        <option value="Muslim">Muslim</option>
                                        <option value="Christian">Christian</option>
                                        <option value="Sikh">Sikh</option>
                                        <option value="Other">Other</option>
                                    </select>
                                </div>

                                <div class="form-group">
                                    <label for="gender">Gender</label>
                                    <select class="form-control" id="gender" name="gender" required>
                                        <option value="">Select Gender</option>
                                        <option value="Male">Male</option>
                                        <option value="Female">Female</option>
                                        <option value="Other">Other</option>
                                    </select>
                                </div>

                                <div class="form-group">
                                    <label for="age">Age</label>
                                    <input type="number" class="form-control" id="age" name="age" min="1" max="100"
                                        required>
                                </div>
                                <div class="form-group">
                                    <label for="position">Position</label>
                                    <input type="text" class="form-control" id="position" name="position" required>
                                </div>
                                <div class="form-group">
                                    <label for="salary">Salary</label>
                                    <input type="number" class="form-control" id="salary" name="salary" required>
                                </div>

                                <div class="form-group">
                                    <label for="date_of_birth">Date of Birth</label>
                                    <input type="date" class="form-control" id="date_of_birth" name="date_of_birth"
                                        required>
                                </div>
                                <div class="form-group">
                                    <label for="address">Address</label>
                                    <textarea class="form-control" id="address" name="address" required></textarea>
                                </div>
                                <div class="form-group">
                                    <label for="starting_date">Starting Date</label>
                                    <input type="date" class="form-control" id="starting_date" name="starting_date"
                                        required>
                                </div>
                                <div class="form-group">
                                    <label for="ending_date">Ending Date</label>
                                    <input type="date" class="form-control" id="ending_date" name="ending_date"
                                        required>
                                </div>
                                <button type="submit" class="btn btn-primary">Add Employee</button>
                            </form>
                        </div>
                    </div>

                    <!-- Employee Data Table -->
                    <div class="card shadow mb-4">
                        <div class="card-header py-3">
                            <h6 class="m-0 font-weight-bold text-primary">Employee List</h6>
                        </div>
                        <div class="card-body">
                            <div class="table-responsive">
                                <table id="employeeTable" class="table table-bordered" width="100%" cellspacing="0">
                                    <thead>
                                        <tr>
                                            <th>ID</th>
                                            <th>Email</th>
                                            <th>Name</th>
                                            <th>Position</th>
                                            <th>EMP ID</th>
                                            <th>Salary</th>
                                            <th>Phone</th>
                                            <th>Blood group</th>
                                            <th>Religion</th>
                                            <th>Gender</th>
                                            <th>Age</th>
                                            <th>Address</th>
                                            <th>DOB</th>
                                            <th>Starting</th>
                                            <th>Ending</th>
                                            <th>Created At</th>
                                            <th>Last Update</th>
                                            <th>Status</th>
                                        </tr>
                                    </thead>
                                    <tbody></tbody>
                                </table>
                            </div>
                        </div>
                    </div>
                </div>


                <?php $this->load->view('admin/footer'); ?>
            </div>
        </div>

        <!-- JavaScript imports -->
        <script src="<?php echo base_url(); ?>assets/admin/vendor/jquery/jquery.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/bootstrap/js/bootstrap.bundle.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/jquery.dataTables.min.js"></script>
        <script src="<?php echo base_url(); ?>assets/admin/vendor/datatables/dataTables.bootstrap4.min.js"></script>
        <script src="https://cdn.jsdelivr.net/npm/sweetalert2@11"></script>
        <script src="https://cdn.jsdelivr.net/npm/jsbarcode@3.11.5/dist/JsBarcode.all.min.js"></script>


        <script>
            $(document).ready(function () {
                const employeeTable = $('#employeeTable').DataTable({
                    ajax: {
                        url: '<?php echo base_url("Admin/get_all_employees"); ?>',
                        dataSrc: ''
                    },
                    columns: [
                        {
                            data: 'id',
                            render: function (data, type, row) {
                                return `
                        <button class="btn btn-warning btn-sm edit-btn" 
                        data-id="${data}" 
                        data-email="${row.email}" 
                        data-name="${row.name}" 
                        data-position="${row.position}" 
                        data-salary="${row.salary}" 
                        data-phone="${row.phone}"
                        data-address="${row.address}"
                        data-date_of_birth="${row.date_of_birth}"
                        data-starting_date="${row.starting_date}"
                        data-ending_date="${row.ending_date}">
                            Edit
                        </button>
                        <button class="btn btn-danger btn-sm delete-btn" data-id="${data}">
                            Delete
                        </button>
                        <button class="btn btn-info btn-sm barcode-btn" 
                        data-name="${row.name}" 
                        data-empid="${row.emp_number}">
                        Generate Barcode
                        </button>`;
                            }
                        },
                        { data: 'email' },
                        { data: 'name' },
                        { data: 'position' },
                        { data: 'emp_number' },
                        { data: 'salary' },
                        { data: 'phone' },
                        { data: 'blood_group' },
                        { data: 'religion' },
                        { data: 'gender' },
                        { data: 'age' },
                        { data: 'address' },
                        { data: 'date_of_birth' },
                        { data: 'starting_date' },
                        { data: 'ending_date' },
                        { data: 'created_at' },
                        { data: 'updated_at' },
                        { data: 'status' },

                    ]
                });

                $('#addEmployeeForm').on('submit', function (e) {
                    e.preventDefault();

                    const empNumber = $('#emp_number').val();
                    if (!empNumber) {
                        Swal.fire('Error', 'Please generate an Employee ID before submitting the form.', 'error');
                        return;
                    }

                    // Proceed with form submission
                    $.ajax({
                        url: '<?php echo base_url("Admin/add_employee"); ?>',
                        type: 'POST',
                        data: $(this).serialize(),
                        success: function (response) {
                            const result = JSON.parse(response);
                            if (result.status === 'success') {
                                Swal.fire('Success', 'Employee added successfully.', 'success');
                                $('#addEmployeeForm')[0].reset();
                                $('#employeeTable').DataTable().ajax.reload();
                            } else {
                                Swal.fire('Error', result.message || 'Failed to add employee.', 'error');
                            }
                        },
                        error: function () {
                            Swal.fire('Error', 'An unexpected error occurred.', 'error');
                        }
                    });
                });


                $('#employeeTable').on('click', '.edit-btn', function () {
                    const employeeId = $(this).data('id') || '';
                    const currentEmail = $(this).data('email') || '';
                    const currentName = $(this).data('name') || '';
                    const currentPosition = $(this).data('position') || '';
                    const currentSalary = $(this).data('salary') || '';
                    const currentPhone = $(this).data('phone') || '';
                    const currentAddress = $(this).data('address') || '';
                    const currentDOB = $(this).data('date_of_birth') || '';
                    const currentStartingDate = $(this).data('starting_date') || '';
                    const currentEndingDate = $(this).data('ending_date') || '';

                    Swal.fire({
                        title: 'Edit Employee',
                        html: `
            <input id="editEmail" class="swal2-input" placeholder="Email" value="${currentEmail}">
            <input id="editName" class="swal2-input" placeholder="Name" value="${currentName}">
            <input id="editPosition" class="swal2-input" placeholder="Position" value="${currentPosition}">
            <input id="editSalary" class="swal2-input" type="number" placeholder="Salary" value="${currentSalary}">
            <input id="editPhone" class="swal2-input" placeholder="Phone" value="${currentPhone}">
            <input id="editAddress" class="swal2-input" type="textarea" placeholder="Address" value="${currentAddress}">
            <input id="editDOB" class="swal2-input" type="date" placeholder="Date of Birth" value="${currentDOB}">
            <input id="editStartingDate" class="swal2-input" type="date" placeholder="Starting Date" value="${currentStartingDate}">
            <input id="editEndingDate" class="swal2-input" type="date" placeholder="Ending Date" value="${currentEndingDate}">
        `,
                        confirmButtonText: 'Save Changes',
                        showCancelButton: true,
                        preConfirm: () => {
                            const email = $('#editEmail').val();
                            const name = $('#editName').val();
                            const position = $('#editPosition').val();
                            const salary = $('#editSalary').val();
                            const phone = $('#editPhone').val();
                            const address = $('#editAddress').val();
                            const date_of_birth = $('#editDOB').val();
                            const starting_date = $('#editStartingDate').val();
                            const ending_date = $('#editEndingDate').val();

                            if (!email || !name || !position || !salary || !phone || !address || !date_of_birth || !starting_date || !ending_date) {
                                Swal.showValidationMessage('All fields are required!');
                                return false;
                            }

                            return { email, name, position, salary, phone, address, date_of_birth, starting_date, ending_date };
                        }
                    }).then((result) => {
                        if (result.isConfirmed) {
                            const { email, name, position, salary, phone, address, date_of_birth, starting_date, ending_date } = result.value;
                            $.ajax({
                                url: `<?php echo base_url("Admin/update_employee"); ?>/${employeeId}`,
                                type: 'POST',
                                data: { email, name, position, salary, phone, address, date_of_birth, starting_date, ending_date },
                                success: function (response) {
                                    const result = JSON.parse(response);
                                    if (result.status === 'success') {
                                        Swal.fire('Updated!', 'Employee record has been updated.', 'success');
                                        $('#employeeTable').DataTable().ajax.reload();
                                    } else {
                                        Swal.fire('Error!', result.message || 'Failed to update employee.', 'error');
                                    }
                                },
                                error: function () {
                                    Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                                }
                            });
                        }
                    });
                });



                $('#employeeTable').on('click', '.delete-btn', function () {
                    const employeeId = $(this).data('id');

                    Swal.fire({
                        title: 'Are you sure?',
                        text: "This action cannot be undone!",
                        icon: 'warning',
                        showCancelButton: true,
                        confirmButtonText: 'Yes, delete it!',
                        cancelButtonText: 'Cancel'
                    }).then((result) => {
                        if (result.isConfirmed) {
                            $.ajax({
                                url: '<?php echo base_url("Admin/delete_employee"); ?>/' + employeeId,
                                type: 'POST',
                                data: { _method: 'DELETE' },
                                success: function (response) {
                                    const result = JSON.parse(response);
                                    if (result.status === 'success') {
                                        Swal.fire('Deleted!', 'Employee has been deleted.', 'success');
                                        employeeTable.ajax.reload();
                                    } else {
                                        Swal.fire('Error!', result.message || 'Failed to delete employee.', 'error');
                                    }
                                },
                                error: function () {
                                    Swal.fire('Error!', 'An unexpected error occurred.', 'error');
                                }
                            });
                        }
                    });
                });
            });

            $('#generateEmpId').on('click', function () {
                const position = $('#position').val();
                const startDate = $('#starting_date').val();

                if (!position || !startDate) {
                    Swal.fire('Error', 'Please fill in Position and Starting Date before generating Employee ID.', 'error');
                    return;
                }

                $.ajax({
                    url: '<?php echo base_url("Admin/generate_emp_id"); ?>',
                    type: 'POST',
                    data: { position: position, start_date: startDate },
                    success: function (response) {
                        const result = JSON.parse(response);
                        if (result.status === 'success') {
                            $('#emp_number').val(result.emp_id);
                            Swal.fire('Success', 'Employee ID generated successfully.', 'success');
                        } else {
                            Swal.fire('Error', result.message || 'Failed to generate Employee ID.', 'error');
                        }
                    },
                    error: function () {
                        Swal.fire('Error', 'An unexpected error occurred.', 'error');
                    }
                });
            });

            // Generate & Download Barcode
            $('#employeeTable').on('click', '.barcode-btn', function () {
                const empId = $(this).data('empid');  // from data-empid
                const name = $(this).data('name');

                Swal.fire({
                    title: 'Barcode for ' + (name || 'Employee'),
                    html: '<svg id="barcode"></svg>',
                    showCancelButton: true,
                    cancelButtonText: 'Close',
                    confirmButtonText: 'Download Barcode',
                    didOpen: () => {
                        // Log it for debugging; check the console
                        console.log("Generating barcode for empId:", empId);

                        if (empId && empId.trim() !== '') {
                            // Generate the barcode once the modal is open
                            JsBarcode('#barcode', empId, {
                                format: 'code128',
                                lineColor: '#000',
                                width: 2,
                                height: 60,
                                displayValue: true
                            });
                        } else {
                            // Fallback text if empId is empty
                            document.getElementById('barcode').textContent = 'No Employee ID found!';
                        }
                    },
                    preConfirm: () => {
                        // Convert the SVG to a Blob and download as .svg
                        const svgElement = document.getElementById('barcode');
                        const svgData = new XMLSerializer().serializeToString(svgElement);
                        const svgBlob = new Blob([svgData], { type: 'image/svg+xml;charset=utf-8' });
                        const svgUrl = URL.createObjectURL(svgBlob);

                        // Create a link to download the SVG
                        const downloadLink = document.createElement('a');
                        downloadLink.href = svgUrl;
                        downloadLink.download = (empId || 'barcode') + '.svg';
                        document.body.appendChild(downloadLink);
                        downloadLink.click();
                        document.body.removeChild(downloadLink);
                    }
                });
            });



        </script>



    <!-- JavaScript for Notifications -->
     <?php $this->load->view('admin/script'); ?>

</body>

</html>